export type ManagedUser = {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
    explanation_language: string;
    created_at: string;
};

export type TranslationMistake = {
    original: string;
    correction: string;
    category: string;
    category_label: string;
    explanation: string;
};

export type TranslationLookup = {
    phrase: string;
    danish: string;
    dictionary_form: string;
};

export type Translation = {
    html: string;
    text: string;
    mistakes: TranslationMistake[];
    vocabulary: TranslationLookup[];
};

export type Alternative = {
    alternative: string;
    note: string;
};

export type TextListItem = {
    id: number;
    title: string;
    helper_language: string;
    updated_at: string;
};

export type EditableText = {
    id: number;
    title: string | null;
    helper_language: string;
    body: string;
};

export type Paginated<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
};
